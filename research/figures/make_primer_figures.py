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
import re
import sys

FONT = "'Hiragino Sans','Noto Sans JP','Yu Gothic',sans-serif"
# 意味を持つ要素にだけ色を使う。明地と暗地の両方で読める中間の色を選ぶ。
ACCENT = "#6366f1"
STOP = "#dc2626"
LINE = 18  # 行送り
FILL_OPACITY = "0.06"


class Figure:
    """箱と矢印と小さな注記からなる1枚の図。"""

    def __init__(self, name, width, height, title):
        self.name = name
        self.width = width
        self.height = height
        self.title = title
        self.nodes = []
        self.edges = []
        self.notes = []

    def box(self, nid, x, y, w, h, lines, tone="plain"):
        self.nodes.append((nid, x, y, w, h, lines, tone))

    def edge(self, src, dst, label="", dashed=False, tone="plain", side=None):
        self.edges.append((src, dst, label, dashed, tone, side))

    def note(self, x, y, text, anchor="start", size=12):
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

    def svg(self):
        out = [
            '<?xml version="1.0" encoding="UTF-8"?>',
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}" '
            f'height="{self.height}" viewBox="0 0 {self.width} {self.height}" '
            f'role="img" aria-label="{html.escape(self.title)}" '
            f'font-family="{FONT}" '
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
                mx, my = (x1 + x2) / 2, (y1 + y2) / 2
                w = len(label) * 12 + 10
                out.append(
                    f'<rect x="{mx - w / 2:.0f}" y="{my - 10:.0f}" width="{w:.0f}" '
                    f'height="17" rx="3" fill="currentColor" fill-opacity="0.001"/>'
                    f'<text x="{mx:.0f}" y="{my + 4:.0f}" text-anchor="middle" '
                    f'font-size="11.5" fill="{self._stroke(tone)}">{html.escape(label)}</text>'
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
                size = 13 if i == 0 else 11.5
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
    f.box("md", 30, 95, 130, 58, ["Markdown", "1ファイル"])
    f.box("parse", 200, 95, 130, 58, ["suikou check", "1回だけ実行"])
    f.box("local", 410, 30, 320, 58, ["修正する箇所", "docs/a.md:12:8 この語を置き換える"])
    f.box("doc", 410, 160, 320, 58, ["書き直しの方針", "箇条書きを地の文に戻す"])
    f.edge("md", "parse", "読む")
    f.edge("parse", "local", "行と列を持つ", side="h")
    f.edge("parse", "doc", "文書全体に対する", side="h")
    f.note(410, 110, "位置を持つ指摘は最大20件に切る")
    f.note(410, 128, "指標は数値ではなく指示文へ変換する")
    return f


def fig_tokenize():
    """分かち書きが無い文を形態素へ割り、語種を添える。"""
    f = Figure("tokenize", 760, 230, "形態素への分割と語種")
    f.box("src", 30, 30, 700, 46, ["設定を読み、検査する", "入力。語の間に空白が無い"])
    cells = [("設定", "漢"), ("を", "—"), ("読み", "和"), ("検査", "漢"), ("する", "和")]
    x = 30
    for i, (surface, goshu) in enumerate(cells):
        w = 72 if len(surface) > 1 else 52
        tone = "accent" if goshu == "漢" else "plain"
        f.box(f"t{i}", x, 120, w, 46, [surface, goshu], tone)
        x += w + 12
    f.edge("src", "t0", "形態素解析", side="v")
    f.note(380, 136, "読点は語として数えない")
    f.note(380, 154, "助詞の `を` も母数に入らない")
    f.note(30, 200, "漢語の割合（漢語率）は、色を付けた自立語の数から求める")
    return f


def fig_renyo():
    """連用中止を切る前と後。"""
    f = Figure("renyo", 760, 200, "連用中止を切る")
    f.box("before", 30, 30, 330, 58, ["設定を読み、検査を実行する", "連用形で2つの節をつなぐ"])
    f.box("after", 430, 30, 300, 58, ["設定を読む。検査を実行する", "句点で切る"])
    f.box("mark", 430, 120, 300, 52, ["設定を読んだ場合は実行する", "関係を示す語を置く"], "accent")
    f.edge("before", "after", "句点で切る", side="h")
    f.edge("after", "mark", "関係が消える", side="v", tone="accent")
    f.note(30, 130, "切ると2文の関係が本文から消える。")
    f.note(30, 148, "条件なら「場合は」、目的なら「ために」を")
    f.note(30, 166, "置き直す。これが関係を示す語である。")
    return f


def fig_rule_gate():
    """規則の採否。人間のコーパスでの発火率が門になる。"""
    f = Figure("rule-gate", 760, 280, "規則の採否の判定")
    f.box("idea", 30, 110, 140, 56, ["規則の候補", "直感または文献"])
    f.box("measure", 240, 110, 160, 56, ["人間のコーパス", "693文書に当てる"])
    f.box("reject", 480, 30, 250, 56, ["[rejected] へ記録", "再導入を禁じる"], "stop")
    f.box("ship", 480, 190, 250, 56, ["閾値を較正して採用", "型ごとに調整する"], "accent")
    f.edge("idea", "measure", "測る", side="h")
    f.edge("measure", "reject", "発火率 85%", side="h", tone="stop")
    f.edge("measure", "ship", "発火率 17%", side="h", tone="accent")
    f.note(480, 110, "人間の文書で発火する規則は、")
    f.note(480, 128, "書き手を妨げる規則である")
    return f


def fig_threshold():
    """人間の範囲と AI の範囲の間に閾値を置く。"""
    f = Figure("threshold", 760, 210, "閾値の位置")
    f.box("hum", 60, 60, 230, 54, ["人間の文書", "0.569 – 0.581"])
    f.box("th", 330, 60, 110, 54, ["閾値 0.60", "この間に置く"], "accent")
    f.box("ai", 480, 60, 230, 54, ["AI の文書", "0.629 – 0.665"], "stop")
    f.edge("hum", "th", "上端", side="h")
    f.edge("ai", "th", "下端", side="h", tone="stop")
    f.note(60, 150, "例は語彙の多様度（MATTR）である。2つの範囲が重なる指標は、")
    f.note(60, 168, "閾値をどこに置いても人間の文書を不合格にする。だから採らない。")
    return f


def fig_targets():
    """判定ごとに読む範囲を変える。"""
    f = Figure("targets", 760, 290, "計測の対象の分離")
    f.box("head", 30, 30, 150, 46, ["見出しのブロック"])
    f.box("prose", 30, 115, 150, 46, ["地の文のブロック"])
    f.box("item", 30, 200, 150, 46, ["箇条書きのブロック"])
    f.box("hrule", 420, 30, 310, 46, ["見出しの規則。体言止めを見る"])
    f.box("vocab", 420, 115, 310, 46, ["語彙の指標。漢語率を測る"])
    f.box("struct", 420, 200, 310, 46, ["文構造の指標。連用中止を測る"])
    f.edge("head", "hrule", "見出しだけ", side="h")
    f.edge("prose", "vocab", "地の文と", side="h")
    f.edge("item", "vocab", "箇条書きの両方", side="h")
    f.edge("prose", "struct", "地の文だけ", side="h", tone="accent")
    f.note(30, 275, "箇条書きを除外すると、箇条書きが主体の文書では本文の8割以上が母数から消える")
    return f


def fig_layers():
    """1つの段落が3層をどこで直されるか。"""
    f = Figure("layers", 760, 300, "三層を通る段落")
    f.box("skill", 30, 40, 150, 62, ["SKILL.md", "任意。読ませる"])
    f.box("draft", 230, 40, 130, 62, ["初稿", "書き手が書く"])
    f.box("hook", 410, 40, 140, 62, ["hooks", "推奨。問う"])
    f.box("check", 600, 40, 130, 62, ["check", "必須。判定"])
    f.box("word", 230, 190, 150, 62, ["語と文の選択", "指示で動く"], "accent")
    f.box("struct", 440, 190, 290, 62, ["地の文と箇条書きの比率", "指示ごとに別の方向へ動く"], "stop")
    f.edge("skill", "draft", "指針を渡す", side="h")
    f.edge("draft", "hook", "書いた直後", side="h")
    f.edge("hook", "check", "意図を確認", side="h")
    f.edge("skill", "word", "動かせる", side="v", tone="accent")
    f.edge("skill", "struct", "動かせない", side="v", tone="stop", dashed=True)
    f.note(30, 270, "構造の指標は指示では管理できない。だから hooks と check が要る")
    return f


def fig_flow():
    """構成を固めてから書き、検査は1回で終える。"""
    f = Figure("flow", 760, 250, "文書の作成の流れ")
    f.box("plot", 30, 40, 140, 58, ["plot", "節と問いと意図"])
    f.box("ok", 220, 40, 110, 58, ["人の承認", "構成を固める"], "accent")
    f.box("brief", 380, 40, 130, 58, ["brief", "守る制約"])
    f.box("write", 560, 40, 170, 58, ["執筆と hook", "書いた直後に問う"])
    f.box("check", 380, 160, 130, 58, ["check", "1回だけ"])
    f.box("fix", 560, 160, 170, 58, ["修正", "1回でまとめる"])
    f.edge("plot", "ok", "出す", side="h")
    f.edge("ok", "brief", "承認の後", side="h")
    f.edge("brief", "write", "渡す", side="h")
    f.edge("write", "check", "書き終えたら", side="v")
    f.edge("check", "fix", "一覧で返る", side="h")
    f.note(30, 190, "check と修正を繰り返さない。")
    f.note(30, 208, "2回目は確認のためだけに使う。")
    return f


def fig_moved():
    """指示で動いた指標と動かない指標。"""
    f = Figure("moved", 760, 270, "指示で動くものと動かないもの")
    f.box("inst", 30, 100, 150, 62, ["執筆前の指示", "3組の語を渡す"])
    f.box("word", 280, 30, 200, 56, ["記録 → ログ", "14件から1件へ"], "accent")
    f.box("rel", 280, 110, 200, 56, ["関係を示す語", "8.5% から 10.5% へ"], "accent")
    f.box("kango", 280, 190, 200, 56, ["漢語率", "0.5135 から 0.5000"], "stop")
    f.box("sent", 550, 190, 180, 56, ["一文の字数", "27字のまま"], "stop")
    f.edge("inst", "word", "動く", side="h", tone="accent")
    f.edge("inst", "rel", "動く", side="h", tone="accent")
    f.edge("inst", "kango", "動かない", side="h", tone="stop", dashed=True)
    f.edge("kango", "sent", "同じ原因", side="h", tone="stop", dashed=True)
    f.note(550, 110, "動かない2つは、複文を")
    f.note(550, 128, "作れないことに由来する")
    return f


def fig_boundary():
    """辞書への依存を1モジュールへ閉じる。"""
    f = Figure("boundary", 760, 230, "辞書への依存の境界")
    f.box("rules", 30, 40, 180, 58, ["規則と指標", "20以上のモジュール"])
    f.box("trait", 280, 40, 200, 58, ["Morphology トレイト", "境界はここ"], "accent")
    f.box("lindera", 550, 40, 180, 58, ["lindera", "辞書を同梱"])
    f.box("test", 280, 150, 200, 52, ["辞書なしのビルド", "本体を検証できる"], "accent")
    f.edge("rules", "trait", "この型だけを見る", side="h")
    f.edge("trait", "lindera", "差し替えられる", side="h")
    f.edge("trait", "test", "既定の feature", side="v", tone="accent")
    f.note(550, 160, "素性の順序が変わると")
    f.note(550, 178, "語種の判定が静かに壊れる")
    return f


def write(fig, out_dir):
    path = pathlib.Path(out_dir) / f"{fig.name}.drawio.svg"
    path.write_text(fig.svg() + "\n", encoding="utf-8")
    return path


MARK = re.compile(r"[ \t]*<!--figure:\s*([\w-]+)\s*\|\s*(.*?)-->", re.S)


def build_page(template, out_dir, figures):
    """雛形の目印を図の本体へ置き換え、番号を出現順に振る。

    `<img>` では SVG が `currentColor` を継承せず、明暗の切り替えに追従しない。
    そのためインラインで展開する。番号を人が振ると、節を入れ替えたときに崩れる。
    """
    src = pathlib.Path(template).read_text(encoding="utf-8")
    svgs = {f.name: f.svg().split("\n", 1)[1] for f in figures}
    missing = []
    counter = [0]

    def repl(m):
        name, caption = m.group(1), " ".join(m.group(2).split())
        if name not in svgs:
            missing.append(name)
            return m.group(0)
        counter[0] += 1
        body = "\n".join("    " + line for line in svgs[name].splitlines())
        return (
            f'  <figure class="fig" id="fig-{name}">\n    <div>\n{body}\n    </div>\n'
            f'    <figcaption><b>図{counter[0]}.</b> {caption}</figcaption>\n  </figure>'
        )

    out = MARK.sub(repl, src)
    if missing:
        raise SystemExit(f"雛形が参照する図が無い: {missing}")
    left = MARK.findall(out)
    if left:
        raise SystemExit(f"置き換えに失敗した目印がある: {left}")
    path = pathlib.Path(out_dir) / "index.html"
    path.write_text(out, encoding="utf-8")
    return path, counter[0]


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "."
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
    for fig in figures:
        print(write(fig, out))
    template = pathlib.Path(__file__).with_name("primer.template.html")
    path, n = build_page(template, out, figures)
    print(f"{path}（図 {n} 枚を展開）")


if __name__ == "__main__":
    main()
